import {
    getToken
} from './utils/util'
App({
    onLaunch: async function () {

        try {
            const updateManager = wx.getUpdateManager()
            updateManager.onCheckForUpdate(function (res) {
                // 请求完新版本信息的回调
                console.log(res.hasUpdate)
            })
            updateManager.onUpdateReady(function () {
                updateManager.applyUpdate()
            })

        } catch (err) {
            console.error(err)
        }

        try {
            const token = await getToken()
        } catch (err) {
            console.log('app get token err', err)
        }

    },
    globalData: {
        score: null
    }
})